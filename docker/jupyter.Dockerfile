FROM python:3.12-slim
WORKDIR /app
RUN pip install --no-cache-dir jupyter papermill numpy pandas scipy matplotlib pyo3==0.21
COPY python/notebooks ./notebooks
COPY python/tests ./tests
EXPOSE 8888
CMD ["jupyter", "notebook", "--ip=0.0.0.0", "--port=8888", "--no-browser", "--allow-root", "--NotebookApp.token=''"]
